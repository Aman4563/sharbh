# Nautobot

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [nautobot/nautobot](https://github.com/nautobot/nautobot) *(`docs.nautobot.com`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE.txt` and `NOTICE` verified)
* **Language / Stack:** **Python** network source of truth and automation platform (`nautobot/`, `docker/`, `development/`, `examples/`, `changes/`, `scripts/`, `pyproject.toml`, `poetry.lock`, `tasks.py`, `conftest.py`, `invoke.yml.example`, `install.sh`, `mkdocs.yml`, `nautobot.code-workspace`, `.devcontainer/`, `.djlint_rules.yaml`, `.yamllint.yaml`, `renovate.json`, `CHANGELOG.md`, `SECURITY.md`, `NOTICE`, `LICENSE.txt`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Nautobot** (`nautobot/nautobot`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nautobot/nautobot` | SPDX `Apache-2.0` | release `v3.3.2` | stars `1,670` | pushed `2026-12-24` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships administrative/task tooling (`tasks.py`, `invoke.yml.example`, `install.sh`) alongside API automation. |
| **TUI** | None | Web application, CLI admin tasks, and REST/GraphQL APIs only. |
| **Desktop GUI** | None | No bundled desktop app. |
| **IDE** | Partial | Ships `.devcontainer/` and `nautobot.code-workspace` for contributor workflows. |
| **Web** | Full | Primary network source-of-truth web interface under `nautobot/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | Web interface only; no native tablet app. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,670` stars, `440` forks, and `979` open issues on `nautobot/nautobot` (`develop` default branch).
* **Verified dual-track releases:** `v3.3.2` (`2026-12-22`), `v3.3.1` (`2026-12-21`), `v2.4.49` (`2026-12-21`, parallel `v2.4.x` LTS track), and `v3.3.0` (`2026-12-07`), pushed `2026-12-24`.
* **Dependency & packaging hygiene:** Uses `pyproject.toml`, `poetry.lock`, `docker/`, `renovate.json`, `LICENSE.txt`, `NOTICE`, and `SECURITY.md`.
* **High open-issue volume:** `979` open issues across `1,670` stars signals broad enterprise automation demand and heavy backlog triage.

---

## Core Concepts and Technical Mechanisms

* **Network source-of-truth core (`nautobot/`):** Models racks, IPAM, circuits, devices, and automation metadata inside a structured Python web platform.
* **Dual-branch LTS maintenance (`v3.3.x` & `v2.4.x`):** Ships synchronized patches across both `v3.3.2` (`2026-12-22`) and long-lived LTS `v2.4.49` (`2026-12-21`).
* **Pinned Poetry toolchain (`pyproject.toml`, `poetry.lock`):** Locks Python dependencies reproducibly for deployment and contributor builds.
* **Containerized runtime (`docker/`, `development/`):** Packages server and development environments separately for predictable operations.
* **Structured changelog fragments (`changes/`, `CHANGELOG.md`):** Tracks per-PR release notes cleanly across concurrent feature and LTS branches.
* **Developer workspace configs (`.devcontainer/`, `nautobot.code-workspace`):** Standardizes onboarding for plugin and core contributors.
* **Automation runner tasks (`tasks.py`, `invoke.yml.example`, `scripts/`):** Exposes repeatable build, test, and maintenance workflows.
* **Template and YAML linting (`.djlint_rules.yaml`, `.yamllint.yaml`):** Enforces consistency across web templates and declarative YAML files.
* **Automated dependency PRs (`renovate.json`):** Keeps container and Python dependency versions refreshed continuously.
* **Attribution and security docs (`LICENSE.txt`, `NOTICE`, `SECURITY.md`):** Publishes **`Apache-2.0`** notices and vulnerability disclosure instructions transparently.
* **Why Sharbh uses it as Interop:** Sharbh keeps local workspaces free of Python/database inventory servers, and classifies **`Apache-2.0`** `Nautobot` strictly as an optional remote network-inventory **`Interop`** platform (`ADR-0008`).

```mermaid
flowchart LR
    Inv["Devices / IPAM / Circuits"] --> NB["Nautobot Server (v3.3.2 / LTS v2.4.49)"]
    Git["examples/ & docker/ (App Config)"] --> NB
    NB --> Auto["Salt / Tinkerbell / Metal3 Automation"]
    NetBox["NetBox (Peer Network SoT)"] --> Auto
    Sharbh["Sharbh / srx-verify (Remote API Interop)"] --> NB
```

---

## Release Notes and Feature Evolution

* **`v3.3.2` (`2026-12-22`, pushed `2026-12-24`, `1,670` stars, `Apache-2.0`):** Rapid hotfix release right after `v3.3.1` (`2026-12-21`) and `v3.3.0` (`2026-12-07`).
* **Long-lived `v2.4.x` LTS track:** `v2.4.49` shipped `2026-12-21` alongside `v3.3.x`, giving enterprises a stable migration runway.
* **Large backlog (`979` open issues, `440` forks):** Active enterprise network-automation community running far more open issues per star than `NetBox`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `pyproject.toml`, `poetry.lock`, `docker/` manifests, `invoke.yml.example`, `install.sh`, and `mkdocs.yml`.
* **Security scope:** Serve the web interface behind SSO/TLS, isolate database and cache tiers on private networks, rotate API tokens regularly, and audit `v3.3.x` vs. LTS `v2.4.x` upgrade notes carefully before migrations.
* **Keybindings:** Browser UI interactions only; automated scripts invoke REST/GraphQL APIs or `tasks.py`.

---

## Developer Workflow Analysis

1. **Choose release line:** Pin LTS `v2.4.49` for conservative fleets or `v3.3.2` for current platform features.
2. **Test upgrades in `docker/`:** Rehearse database migrations against sanitized backups before touching production inventory.
3. **Integrate downstream automation:** Feed verified device and IPAM data into `Salt`, `Tinkerbell`, or `Metal3` pipelines.
4. **Archive inventory receipts:** Log exported version tags and API snapshot digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,670` stars, `440` forks, and `979` open issues on `nautobot/nautobot` (`Apache-2.0`).
* **API throughput & migration runtime:** `Unmeasured` inside the Sharbh benchmark harness.
* **Server + worker idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **High open-issue ratio (`979` open issues):** Signals deep backlog pressure and complex plugin/migration edge cases relative to `1,670` stars.
* **Rapid hotfix cadence:** `v3.3.1` (`2026-12-21`) followed immediately by `v3.3.2` (`2026-12-22`) underlines the value of staging patches carefully.
* **Infrastructure topology disclosure:** Exposing an inventory platform publicly reveals IP plans, rack locations, circuits, and hardware targets.

---

## Architectural Trade-offs and Limitations

* **Network automation focus vs. raw mindshare:** Emphasizes extensibility and LTS `v2.4.x` support, though `NetBox` commands a much larger community (`22,215` stars).
* **Python web monolith vs. lightweight Rust binary:** Rich relational modeling requires database, worker, and web-server operations.
* **External `Interop` vs. embedded DB:** Sharbh keeps network inventory servers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`** network SoT with dual LTS (`v2.4.49`) & `v3.3.2`. | Very high open-issue backlog (`979` vs. `1,670` stars). |
| Clean `poetry.lock`, `NOTICE`, `.devcontainer/`, and `renovate.json`. | Much smaller community than `NetBox` (`22,215` stars). |

| Opportunities | Threats |
| :--- | :--- |
| Appeals to teams prioritizing network-automation apps and LTS. | `NetBox` dominates open-source mindshare and plugins. |
| Pairs with `Salt`, `Tinkerbell`, and `Metal3` for bare-metal ops. | Heavy DB/web upgrade migrations slow major transitions. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Nautobot` as an optional enterprise network-SoT **`Interop`** target beside `NetBox` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Nautobot (`v3.3.2` / `v2.4.49`) | NetBox (`v4.7.8`) | Salt (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Python (web + API) | Python (web + API) | Python (automation) | Pure Rust (`srx-verify`) |
| Primary focus | Network SoT + apps | IPAM / DCIM SoT | Fleet automation | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund database HA, web/worker hosting, backups, and plugin upgrade labor.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants an extensible **`Apache-2.0`** network source of truth with synchronized LTS patches (`v2.4.49`) feeding automation pipelines.
* **SRE / operator:** Wants reproducible `poetry.lock` builds, `docker/` staging stacks, and safe migration rehearsals across `v2.4.x` and `v3.3.x`.
* **Developer:** Wants structured REST/GraphQL inventory endpoints without manually scraping spreadsheets or switch configs.
* **Switching costs and lock-in:** High — custom data models, automation plugins, and populated IPAM records take significant effort to migrate.

---

## STRIDE Threat Model

| Category | Risk in Nautobot (`v3.3.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen API token alters device inventory | Enforce short-lived scoped tokens and SSO |
| **Tampering** | Unreviewed edit corrupts IPAM or wiring data | Require RBAC approvals and backup snapshots |
| **Repudiation** | Silent change breaks downstream `Salt` runs | Export application audit trails externally |
| **Information Disclosure** | Exposed web UI leaks topology and IP plans | Keep behind internal VPN/SSO and TLS |
| **Denial of Service** | Heavy API export stalls web workers | Apply pagination, rate limits, and worker caps |
| **Elevation of Privilege** | Over-scoped automation app accesses secrets | Separate credentials into external secret stores |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Failed `v2.4.x` -> `v3.3.x` migration | High | Medium | Inventory outage | Staging/prod migration fail | Restore DB snapshot and hold LTS `v2.4.49` |
| Back-to-back hotfix gap | Medium | Medium | API or UI regression | Release feed watch | Upgrade to `v3.3.2` after staging soak |
| Exposed inventory endpoint | High | Low | Full network map leak | Ingress audit scan | Restrict access to private SSO network |
| Stale IPAM causes collision | Medium | Medium | Bare-metal provisioning fail | `Tinkerbell`/`Metal3` error | Reconcile inventory and lock subnet edits |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise network-automation, carrier, and bare-metal infrastructure teams. |
| **Positioning & Messaging** | Markets a network source of truth and automation platform (`docs.nautobot.com`). |
| **Distribution & Acquisition Channels** | Distributed via `nautobot/nautobot` (`1,670` stars), `docker/`, `install.sh`, and docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Network to Code sells commercial support and services. |
| **Sales Motion & Adoption Loop** | Adopted by enterprises needing LTS predictability and automation-first apps. |
| **Ecosystem, Partnerships & Moats** | `440` forks, dual `v2.4.x`/`v3.3.x` tracks, and dedicated network-automation community. |
| **Retention, Expansion & Risks** | Heavy `979`-issue backlog and `NetBox` scale limit broad developer discovery. |

### Sharbh Counter-GTM Playbook

* **Zero local DB/web bloat:** Keep developer laptops free of Python inventory platforms.
* **Clean remote `Interop`:** Consume read-only API snapshots cleanly inside `srx-verify` (`ADR-0008`).
* **Objective peer matrix:** Compare `Nautobot` (`1,670` stars, `979` issues) transparently beside `NetBox` (`22,215` stars).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Nautobot Effective Today

* Provides an **`Apache-2.0`** network source of truth (`1,670` stars, `440` forks) with dual maintenance lines (`v3.3.2` and LTS `v2.4.49`), `poetry.lock`, and `NOTICE` hygiene.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps inventory databases strictly out-of-process (`ADR-0008`).
* **Snapshot hygiene:** Tracks remote API digests and release tags cleanly inside `srx-verify`.
* **Complementary layering:** Pairs beside `NetBox`, `Salt`, `Tinkerbell`, and `Metal3` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing internal IPAM and physical topology maps to unauthenticated networks.
* Running heavyweight Python/database inventory servers on developer workstations.
* Upgrading major release lines without rehearsing migrations against staging backups.

---

## Primary Sources

* [nautobot/nautobot Repository (Apache-2.0)](https://github.com/nautobot/nautobot)
* [Nautobot Official Documentation](https://docs.nautobot.com)
* [Nautobot `v3.3.2` Release Notes](https://github.com/nautobot/nautobot/releases/tag/v3.3.2)
* [Nautobot `LICENSE.txt` (Apache-2.0)](https://github.com/nautobot/nautobot/blob/develop/LICENSE.txt)
* [Nautobot `SECURITY.md`](https://github.com/nautobot/nautobot/blob/develop/SECURITY.md)

---

## Cross-References

* [NetBox Dossier](../netbox/README.md)
* [Salt Dossier](../salt/README.md)
* [Tinkerbell Dossier](../tinkerbell/README.md)
* [Metal3 Dossier](../metal3/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
